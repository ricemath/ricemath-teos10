function [out, err] = enthalpy(sa, ct, p)
% ENTHALPY TEOS-10 enthalpy.
%   out = ricemath.teos10.enthalpy(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('enthalpy', nargout, sa, ct, p);
end
