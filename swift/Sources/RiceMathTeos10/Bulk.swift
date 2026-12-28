import CRiceMathTeos10

/// The summary of the results of a bulk call. The C library counts; Swift calculates nothing.
public struct Summary: Sendable, Equatable {
    public var count: UInt64 = 0
    public var failed: UInt64 = 0
    public var mean: Double = 0
    public var m2: Double = 0
    public var minRow: UInt64 = 0
    public var minValue: Double = 0
    public var maxRow: UInt64 = 0
    public var maxValue: Double = 0

    public init() {}

    init(_ c: rm_teos10_summary) {
        count = c.count
        failed = c.failed
        mean = c.mean
        m2 = c.m2
        minRow = c.min_row
        minValue = c.min_value
        maxRow = c.max_row
        maxValue = c.max_value
    }

    var c: rm_teos10_summary {
        rm_teos10_summary(count: count, failed: failed, mean: mean, m2: m2, min_row: minRow,
                          min_value: minValue, max_row: maxRow, max_value: maxValue)
    }

    /// The summary of the joined input.
    public func merged(with other: Summary) throws -> Summary {
        var dst = c
        var src = other.c
        let code = rm_teos10_bulk_summary_merge(&dst, &src)
        if code != 0 { throw bulkError(code, "summary") }
        return Summary(dst)
    }
}

/// How many results lie below a limit and at or above it.
public struct LimitCount: Sendable, Equatable {
    public let limit: Double
    public let below: UInt64
    public let atOrAbove: UInt64
}

/// The statistics of a bulk call.
public struct BulkStatistics: Sendable, Equatable {
    public let summary: Summary
    public let limits: [LimitCount]
    /// The counts of the histogram bins, or nil.
    public let histogram: [UInt64]?
    public let histogramBelow: UInt64
    public let histogramAbove: UInt64
}

/// The result columns of a bulk call.
public struct BulkResult: Sendable, Equatable {
    /// One array for each result of the function.
    public let outputs: [[Double]]
    /// 0 for a row with a value; a row with a nonzero status has a NaN result.
    public let status: [Int32]
}

func bulkError(_ code: Int32, _ field: String) -> Teos10Error {
    let text: String
    switch code {
    case 4: text = "a required pointer is null"
    case 7: text = "the function name is not known"
    case 8: text = "the number of input columns is wrong"
    case 9: text = "the number of result columns is wrong"
    case 10: text = "the size of the statistics value is wrong"
    case 11: text = "the parts do not match"
    case 12: text = "the histogram or the groups are wrong"
    default: text = "the bulk call failed"
    }
    return Teos10Error(kind: .bulk, field: field, reason: text, code: code)
}

/// Calls of one function over columns of numbers.
public enum Bulk {
    private static func counts(_ function: String, _ inputs: [[Double]]) throws -> (UInt32, Int, Int) {
        let id = rm_teos10_bulk_function_id(function)
        if id < 0 { throw bulkError(RM_TEOS10_BULK_UNKNOWN_FUNCTION, "function") }
        let nIn = Int(rm_teos10_bulk_input_count(UInt32(id)))
        let nOut = Int(rm_teos10_bulk_output_count(UInt32(id)))
        if inputs.count != nIn { throw bulkError(RM_TEOS10_BULK_INPUT_COUNT, "inputs") }
        let rows = inputs.map(\.count).max() ?? 0
        if inputs.contains(where: { $0.count != rows && $0.count != 1 }) {
            throw Teos10Error(kind: .invalidInput, field: "inputs",
                              reason: "each column needs one number for each row, or one number")
        }
        return (UInt32(id), nOut, rows)
    }

    /// A column of one number is used for every row.
    /// Runs the function for each row. The names are the names of the C library, for example `rho_t`.
    public static func call(_ function: String, inputs: [[Double]]) throws -> BulkResult {
        let (id, nOut, rows) = try counts(function, inputs)
        return try run(id, rows, inputs, nOut, nil).0
    }

    /// Runs the function and also gives the statistics.
    public static func callStats(
        _ function: String, inputs: [[Double]], limits: [Double] = [],
        histogram: (low: Double, high: Double, bins: Int)? = nil
    ) throws -> (BulkResult, BulkStatistics) {
        let (id, nOut, rows) = try counts(function, inputs)
        let options = StatsOptions(limits: limits, histogram: histogram)
        let (result, stats) = try run(id, rows, inputs, nOut, options)
        return (result, stats!)
    }

    private struct StatsOptions {
        let limits: [Double]
        let histogram: (low: Double, high: Double, bins: Int)?
    }

    private static func run(
        _ id: UInt32, _ rows: Int, _ inputs: [[Double]], _ nOut: Int, _ options: StatsOptions?
    ) throws -> (BulkResult, BulkStatistics?) {
        let ins = inputs.map { column -> UnsafeMutablePointer<Double> in
            let p = UnsafeMutablePointer<Double>.allocate(capacity: Swift.max(rows, 1))
            p.initialize(repeating: 0, count: Swift.max(rows, 1))
            for i in 0..<rows { p[i] = column.count == 1 ? column[0] : column[i] }
            return p
        }
        let outs = (0..<nOut).map { _ -> UnsafeMutablePointer<Double> in
            let p = UnsafeMutablePointer<Double>.allocate(capacity: Swift.max(rows, 1))
            p.initialize(repeating: 0, count: Swift.max(rows, 1))
            return p
        }
        var status = [Int32](repeating: 0, count: Swift.max(rows, 1))
        defer {
            for p in ins + outs { p.deallocate() }
        }
        let inPointers: [UnsafePointer<Double>?] = ins.map { UnsafePointer($0) }
        let outPointers: [UnsafeMutablePointer<Double>?] = outs.map { $0 }
        var limitBuffer = (options?.limits ?? []).map { rm_teos10_limit(limit: $0, below: 0, at_or_above: 0) }
        let bins = options?.histogram?.bins ?? 0
        var counts = [UInt64](repeating: 0, count: Swift.max(bins, 1))
        var stats = rm_teos10_bulk_stats()
        stats.size = rm_teos10_bulk_stats_size()
        let code: Int32 = limitBuffer.withUnsafeMutableBufferPointer { limitPointer in
            counts.withUnsafeMutableBufferPointer { countPointer in
                if let options {
                    stats.limits = limitPointer.baseAddress
                    stats.n_limits = limitPointer.count
                    if let h = options.histogram {
                        stats.hist_low = h.low
                        stats.hist_high = h.high
                        stats.hist_bins = h.bins
                        stats.hist_counts = countPointer.baseAddress
                    }
                }
                return inPointers.withUnsafeBufferPointer { inBuffer in
                    outPointers.withUnsafeBufferPointer { outBuffer in
                        status.withUnsafeMutableBufferPointer { statusBuffer in
                            withUnsafeMutablePointer(to: &stats) { statsPointer in
                                rm_teos10_bulk_call_stats(
                                    id, rows, inBuffer.baseAddress, inBuffer.count,
                                    outBuffer.baseAddress, outBuffer.count, statusBuffer.baseAddress,
                                    options == nil ? nil : statsPointer)
                            }
                        }
                    }
                }
            }
        }
        if code != 0 { throw bulkError(code, "bulk") }
        let result = BulkResult(
            outputs: outs.map { Array(UnsafeBufferPointer(start: $0, count: rows)) },
            status: Array(status.prefix(rows)))
        if options == nil { return (result, nil) }
        let limitCounts = limitBuffer.map { LimitCount(limit: $0.limit, below: $0.below, atOrAbove: $0.at_or_above) }
        return (result, BulkStatistics(
            summary: Summary(stats.summary), limits: limitCounts,
            histogram: bins > 0 ? Array(counts.prefix(bins)) : nil,
            histogramBelow: stats.hist_below, histogramAbove: stats.hist_above))
    }
}
