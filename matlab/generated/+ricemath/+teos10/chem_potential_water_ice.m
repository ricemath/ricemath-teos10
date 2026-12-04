function [out, err] = chem_potential_water_ice(t, p)
% CHEM_POTENTIAL_WATER_ICE TEOS-10 chem_potential_water_ice.
%   out = ricemath.teos10.chem_potential_water_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('chem_potential_water_ice', nargout, t, p);
end
