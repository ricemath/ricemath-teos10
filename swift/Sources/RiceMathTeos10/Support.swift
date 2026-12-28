import CRiceMathTeos10

/// The namespace of the functions of the library.
public enum Teos10 {
    /// The version of the C library.
    public static func version() -> String {
        String(cString: rm_teos10_version())
    }
}

/// The kind of an error.
public enum Teos10ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case invalidStdDev = 7
    case stdDevUnavailable = 8
    /// An error of a bulk call (see `reason`).
    case bulk = 100
}

/// The error that a function throws.
public struct Teos10Error: Error, Sendable, Equatable, CustomStringConvertible {
    public let kind: Teos10ErrorKind
    public let code: Int32
    /// The zero-based position of the failed argument, or nil.
    public let position: Int?
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    init(code: Int32, detail: rm_teos10_error_detail) {
        var raw = Teos10ErrorKind(rawValue: rm_teos10_error_kind(code)) ?? .unknownError
        let low = code & 0xFF
        if raw == .unknownError, let extra = Teos10ErrorKind(rawValue: low), low == 7 || low == 8 {
            raw = extra
        }
        self.kind = raw
        self.code = code
        let pos = Int(code >> 8)
        self.position = pos > 0 ? pos - 1 : nil
        var copy = detail
        self.field = withUnsafeBytes(of: &copy.field) { cText($0) }
        self.reason = withUnsafeBytes(of: &copy.reason) { cText($0) }
        let set = detail.set
        self.expected = set & RM_TEOS10_DETAIL_EXPECTED != 0 ? detail.expected : nil
        self.found = set & RM_TEOS10_DETAIL_FOUND != 0 ? detail.found : nil
        self.index = set & RM_TEOS10_DETAIL_INDEX != 0 ? detail.index : nil
        self.expectedValue = set & RM_TEOS10_DETAIL_EXPECTED_VALUE != 0 ? detail.expected_value : nil
        self.foundValue = set & RM_TEOS10_DETAIL_FOUND_VALUE != 0 ? detail.found_value : nil
    }

    init(kind: Teos10ErrorKind, field: String, reason: String, code: Int32 = 0) {
        self.kind = kind
        self.code = code
        self.position = nil
        self.field = field
        self.reason = reason
        self.expected = nil
        self.found = nil
        self.index = nil
        self.expectedValue = nil
        self.foundValue = nil
    }

    /// The name of the status code in plain words.
    public var kindName: String {
        code == 0 ? "\(kind)" : String(cString: rm_teos10_error_kind_name(code))
    }

    public var description: String {
        "\(kind) in \(field): \(reason)"
    }
}

func cText(_ bytes: UnsafeRawBufferPointer) -> String {
    String(decoding: bytes.prefix(while: { $0 != 0 }), as: UTF8.self)
}

/// Two results.
public struct Pair<T: Sendable>: Sendable {
    public let first: T
    public let second: T
}

/// Three results.
public struct Triple<T: Sendable>: Sendable {
    public let first: T
    public let second: T
    public let third: T
}

extension Pair: Equatable where T: Equatable {}
extension Triple: Equatable where T: Equatable {}

/// The results of `nSquaredProfile`.
public struct NSquaredProfile<T: Sendable>: Sendable {
    public let n2: [T]
    public let pMid: [T]
}

/// The results of `turnerProfile`.
public struct TurnerProfile<T: Sendable>: Sendable {
    public let tu: [T]
    public let rsubRho: [T]
    public let pMid: [T]
}

/// The kind of a note on a result with a standard deviation.
public enum NoteKind: Int32, Sendable {
    case nearLimit = 1
    case unavailable = 2
}

/// A note on a result: 0 in the C library means no note.
public struct Note: Sendable, Equatable, CustomStringConvertible {
    public let code: Int32
    public let kind: NoteKind?
    /// The zero-based position of the input that the note names, or nil.
    public let position: Int?
    public let text: String

    init?(code: Int32) {
        if code == 0 { return nil }
        self.code = code
        self.kind = NoteKind(rawValue: code & 0xFF)
        let pos = Int(code >> 8)
        self.position = pos > 0 ? pos - 1 : nil
        self.text = String(cString: rm_teos10_note_text(code))
    }

    public var description: String { text }
}

/// A value with its standard deviation.
public struct Measured<T: BinaryFloatingPoint & Sendable>: Sendable {
    public var value: T
    public var stdDev: T

    public init(value: T, stdDev: T) {
        self.value = value
        self.stdDev = stdDev
    }

    /// A value with no uncertainty.
    public static func exact(_ value: T) -> Measured<T> {
        Measured(value: value, stdDev: 0)
    }
}

extension Measured where T == Double {
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

extension Measured where T == Float {
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
public struct MeasuredOut<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let value: T
    public let stdDev: T
    public let note: Note?
}

extension MeasuredOut where T == Double {
    init(_ c: rm_measured_out) {
        self.init(value: c.value, stdDev: c.std_dev, note: Note(code: c.note))
    }
}

extension MeasuredOut where T == Float {
    init(_ c: rm_measured_out_f32) {
        self.init(value: c.value, stdDev: c.std_dev, note: Note(code: c.note))
    }
}

/// The result of a `...Propagate` call.
public struct Propagated<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let values: [T]
    public let stdDevs: [T]
    public let notes: [Note?]
    /// Output-major: the derivative of each output with respect to each input, or nil.
    public let gradient: [T]?
}

func check(_ code: Int32, _ detail: rm_teos10_error_detail) throws {
    if code != 0 { throw Teos10Error(code: code, detail: detail) }
}

func callOut<T: BinaryFloatingPoint & Sendable>(
    _ count: Int,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_teos10_error_detail>) -> Int32
) throws -> [T] {
    var out = [T](repeating: 0, count: count)
    var detail = rm_teos10_error_detail()
    let code = out.withUnsafeMutableBufferPointer { buffer in body(buffer.baseAddress!, &detail) }
    try check(code, detail)
    return out
}

func callStruct<O>(
    _ zero: O,
    _ count: Int,
    _ body: (UnsafeMutablePointer<O>, UnsafeMutablePointer<rm_teos10_error_detail>) -> Int32
) throws -> [O] {
    var out = [O](repeating: zero, count: count)
    var detail = rm_teos10_error_detail()
    let code = out.withUnsafeMutableBufferPointer { buffer in body(buffer.baseAddress!, &detail) }
    try check(code, detail)
    return out
}

private func buffer<T: BinaryFloatingPoint>(_ values: [T], capacity: Int = 1) -> UnsafeMutablePointer<T> {
    let pointer = UnsafeMutablePointer<T>.allocate(capacity: Swift.max(values.count, capacity, 1))
    pointer.initialize(repeating: 0, count: Swift.max(values.count, capacity, 1))
    for (i, x) in values.enumerated() { pointer[i] = x }
    return pointer
}

func callProfile<T: BinaryFloatingPoint & Sendable>(
    _ sa: [T], _ ct: [T], _ p: [T], _ lengths: [Int],
    _ body: (
        UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>, Int,
        [UnsafeMutablePointer<T>], UnsafeMutablePointer<rm_teos10_error_detail>
    ) -> Int32
) throws -> [[T]] {
    guard sa.count == ct.count, sa.count == p.count else {
        throw Teos10Error(kind: .invalidInput, field: "sa", reason: "the arrays must have the same length")
    }
    let a = buffer(sa), b = buffer(ct), c = buffer(p)
    let outs = lengths.map { buffer([T](), capacity: $0) }
    defer {
        for pointer in [a, b, c] + outs { pointer.deallocate() }
    }
    var detail = rm_teos10_error_detail()
    let code = body(a, b, c, sa.count, outs, &detail)
    try check(code, detail)
    return zip(outs, lengths).map { Array(UnsafeBufferPointer(start: $0, count: $1)) }
}

func propagateCall<T: BinaryFloatingPoint & Sendable>(
    inputs: Int, outputs: Int, value: [T], stdDev: [T], correlation: [T]?, gradient: Bool,
    body: (
        UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?,
        UnsafeMutablePointer<T>, UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>,
        UnsafeMutablePointer<T>?, UnsafeMutablePointer<rm_teos10_error_detail>
    ) -> Int32
) throws -> Propagated<T> {
    guard value.count == inputs, stdDev.count == inputs else {
        throw Teos10Error(kind: .invalidInput, field: "value",
                          reason: "the function needs \(inputs) values and standard deviations")
    }
    if let corr = correlation, corr.count != inputs * inputs {
        throw Teos10Error(kind: .invalidInput, field: "correlation",
                          reason: "the matrix needs \(inputs * inputs) numbers, row by row")
    }
    let v = buffer(value), s = buffer(stdDev)
    let c = correlation.map { buffer($0) }
    let ov = buffer([T](), capacity: outputs), os = buffer([T](), capacity: outputs)
    let grad = gradient ? buffer([T](), capacity: outputs * inputs) : nil
    let on = UnsafeMutablePointer<Int32>.allocate(capacity: outputs)
    on.initialize(repeating: 0, count: outputs)
    defer {
        for pointer in [v, s, ov, os] { pointer.deallocate() }
        c?.deallocate()
        grad?.deallocate()
        on.deallocate()
    }
    var detail = rm_teos10_error_detail()
    let code = body(v, s, c, ov, os, on, grad, &detail)
    try check(code, detail)
    return Propagated(
        values: Array(UnsafeBufferPointer(start: ov, count: outputs)),
        stdDevs: Array(UnsafeBufferPointer(start: os, count: outputs)),
        notes: (0..<outputs).map { Note(code: on[$0]) },
        gradient: grad.map { Array(UnsafeBufferPointer(start: $0, count: outputs * inputs)) })
}
