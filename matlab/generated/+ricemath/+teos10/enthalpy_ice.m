function [out, err] = enthalpy_ice(t, p)
% ENTHALPY_ICE TEOS-10 enthalpy_ice.
%   out = ricemath.teos10.enthalpy_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('enthalpy_ice', nargout, t, p);
end
