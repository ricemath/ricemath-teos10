function out = ricemath_teos10_call(name, varargin)
    % RICEMATH_TEOS10_CALL Broadcast real arrays through the scalar C exports.
    % out = ricemath_teos10_call(name, args...); single input selects f32.
    % C failures throw ricemath:teos10:<kind name> with error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    is_single = any(cellfun(@(a) isa(a, 'single'), varargin));
    out = ricemath_teos10_mex(name, is_single, varargin{:});
end
