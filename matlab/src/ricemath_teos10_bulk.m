function [values, status, stats] = ricemath_teos10_bulk(name, varargin)
    % RICEMATH_TEOS10_BULK One C call for a whole column of data, with optional statistics.
    % Copyright (c) 2026 Kevin J. Rice
    %   [values, status] = ricemath_teos10_bulk('rho', sa, ct, p)
    % An input with one element is used for every row. A bad row has NaN in values and its
    % code in status; a good row has status 0.
    %   [values, status, stats] = ricemath_teos10_bulk('rho', sa, ct, p, 'Limits', [1020 1026], ...
    %       'Histogram', [1015 1035 8], 'Groups', ids, 'FirstRow', 0)
    % The C library adds the rows to the statistics (no loop in MATLAB). The named parameters
    % follow the inputs: 'Limits', 'Histogram' ([low high bins]), 'Groups' (the group number 0,
    % 1, 2, ... of each row of the whole file), 'FirstRow' and 'Stats' (the stats of a former call,
    % to go on with the next chunk). A call with no named parameter and fewer than three outputs
    % works as before.
    first_option = find(cellfun(@ischar, varargin), 1);
    if isempty(first_option)
        first_option = numel(varargin) + 1;
    end
    inputs = varargin(1:first_option - 1);
    options = varargin(first_option:end);
    if isempty(options) && nargout < 3
        [values, status] = ricemath_teos10_mex('bulk', name, inputs{:});
        return
    end
    previous = [];
    if mod(numel(options), 2) ~= 0
        error('ricemath:teos10:usage', 'the named parameters come in pairs');
    end
    for k = 1:2:numel(options)
        if strcmpi(options{k}, 'Stats')
            previous = options{k + 1};
            options(k:k + 1) = {'FirstRow', previous.first_row};
            break
        end
    end
    if isempty(previous)
        stats = ricemath_teos10_bulk_stats(options{:});
    else
        stats = previous;
        for k = 1:2:numel(options)
            if ~strcmpi(options{k}, 'FirstRow') && ~strcmpi(options{k}, 'Stats')
                error('ricemath:teos10:usage', ...
                      'with Stats the other named parameters are those of Stats');
            end
        end
    end
    [values, status, stats] = ricemath_teos10_mex('bulk_stats', name, stats, inputs{:});
end
