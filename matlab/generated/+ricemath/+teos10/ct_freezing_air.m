function [out, err] = ct_freezing_air(sa, p, saturation_fraction)
% CT_FREEZING_AIR TEOS-10 ct_freezing_air.
%   out = ricemath.teos10.ct_freezing_air(sa, p, saturation_fraction)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
%   saturation_fraction: unitless, from 0 to 1
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('ct_freezing_air', nargout, sa, p, saturation_fraction);
end
