function stats = ricemath_teos10_bulk_merge(a, b)
    % RICEMATH_TEOS10_BULK_MERGE The statistics of the joined input of two parts of a split run.
    % Copyright (c) 2026 Kevin J. Rice
    %   stats = ricemath_teos10_bulk_merge(a, b)
    % The C library does the merge. It is an error when the limits, the histogram or the number
    % of groups differ.
    stats = ricemath_teos10_mex('stats_merge', a, b);
end
