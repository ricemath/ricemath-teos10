function [out, err] = enthalpy_t(sa, t, p)
% ENTHALPY_T TEOS-10 enthalpy_t.
%   out = ricemath.teos10.enthalpy_t(sa, t, p)
% Inputs (real arrays):
%   sa: g/kg
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('enthalpy_t', nargout, sa, t, p);
end
