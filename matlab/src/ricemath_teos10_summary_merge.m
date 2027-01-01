function summary = ricemath_teos10_summary_merge(a, b)
    % RICEMATH_TEOS10_SUMMARY_MERGE Join the summaries of two parts of a bulk run.
    % Copyright (c) 2026 Kevin J. Rice
    % The C library merges. Both input summaries retain their values.
    left = ricemath_teos10_bulk_stats();
    right = ricemath_teos10_bulk_stats();
    left.summary = a;
    right.summary = b;
    merged = ricemath_teos10_bulk_merge(left, right);
    summary = merged.summary;
end
