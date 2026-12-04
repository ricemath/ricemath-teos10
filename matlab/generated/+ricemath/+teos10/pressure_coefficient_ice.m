function [out, err] = pressure_coefficient_ice(t, p)
% PRESSURE_COEFFICIENT_ICE TEOS-10 pressure_coefficient_ice.
%   out = ricemath.teos10.pressure_coefficient_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('pressure_coefficient_ice', nargout, t, p);
end
