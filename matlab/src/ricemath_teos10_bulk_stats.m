function stats = ricemath_teos10_bulk_stats(varargin)
    % RICEMATH_TEOS10_BULK_STATS Empty statistics for the bulk call (the library does the counting).
    % Copyright (c) 2026 Kevin J. Rice
    %   stats = ricemath_teos10_bulk_stats('Limits', [1020 1026], 'Histogram', [1015 1035 8], ...
    %       'Groups', ids, 'FirstRow', 0)
    % Fields: first_row, summary (count, failed, mean, m2, min_row, min_value, max_row,
    % max_value, variance), limits (limit, below, at_or_above), histogram (low, high, counts,
    % below, above; [] when not asked for), group_ids and groups (a struct array of summaries).
    if mod(numel(varargin), 2) ~= 0
        error('ricemath:teos10:usage', 'the named parameters come in pairs');
    end
    limits = zeros(0, 1);
    histogram = [];
    groups = [];
    first_row = 0;
    for k = 1:2:numel(varargin)
        value = varargin{k + 1};
        switch lower(varargin{k})
            case 'limits'
                limits = double(value(:));
            case 'histogram'
                if numel(value) ~= 3 || value(3) < 1 || value(3) ~= fix(value(3))
                    error('ricemath:teos10:stats', ...
                          'Histogram is [low high bins] with 1 bin or more');
                end
                histogram = struct('low', double(value(1)), 'high', double(value(2)), ...
                                   'counts', zeros(value(3), 1), 'below', 0, 'above', 0);
            case 'groups'
                groups = double(value(:));
                if any(isnan(groups)) || any(groups < 0) || any(groups ~= fix(groups))
                    error('ricemath:teos10:stats', 'a group number is not 0 or more');
                end
            case 'firstrow'
                first_row = double(value);
            otherwise
                error('ricemath:teos10:usage', 'unknown named parameter %s', varargin{k});
        end
    end
    empty = struct('count', 0, 'failed', 0, 'mean', NaN, 'm2', 0, 'min_row', NaN, ...
                   'min_value', NaN, 'max_row', NaN, 'max_value', NaN, 'variance', NaN);
    group_cells = [];
    if ~isempty(groups)
        group_cells = repmat(empty, max(groups) + 1, 1);
    end
    stats = struct('first_row', first_row, 'summary', empty, ...
                   'limits', struct('limit', limits, 'below', zeros(numel(limits), 1), ...
                                    'at_or_above', zeros(numel(limits), 1)), ...
                   'histogram', histogram, 'group_ids', groups, 'groups', group_cells);
end
