function [values, status] = ricemath_teos10_bulk(name, varargin)
    % RICEMATH_TEOS10_BULK One C call for a whole column of data.
    % Copyright (c) 2026 Kevin J. Rice
    %   [values, status] = ricemath_teos10_bulk('rho', sa, ct, p)
    % An input with one element is used for every row. A bad row has NaN in values and its
    % code in status; a good row has status 0.
    [values, status] = ricemath_teos10_mex('bulk', name, varargin{:});
end
