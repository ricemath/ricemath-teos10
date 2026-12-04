function varargout = ricemath_teos10_call(name, varargin)
    % RICEMATH_TEOS10_CALL Call one bound function through the MEX gateway.
    %   [out1, ...] = ricemath_teos10_call(name, arg1, ...)
    %
    %   Real arrays in; scalars broadcast; the input shape is kept. If any input is single, the
    %   _f32 export runs and the result is single. A C status throws ricemath:teos10:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    is_single = false;
    for k = 1:numel(varargin)
        is_single = is_single || isa(varargin{k}, 'single');
    end
    count = max(nargout, 1);
    varargout = cell(1, count);
    [varargout{1:count}] = ricemath_teos10_mex(name, is_single, varargin{:});
end
