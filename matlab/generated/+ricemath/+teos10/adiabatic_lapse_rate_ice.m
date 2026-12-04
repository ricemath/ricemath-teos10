function [out, err] = adiabatic_lapse_rate_ice(t, p)
% ADIABATIC_LAPSE_RATE_ICE TEOS-10 adiabatic_lapse_rate_ice.
%   out = ricemath.teos10.adiabatic_lapse_rate_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('adiabatic_lapse_rate_ice', nargout, t, p);
end
