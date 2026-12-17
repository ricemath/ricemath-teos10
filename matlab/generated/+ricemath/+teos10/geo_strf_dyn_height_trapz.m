function [dyn_height, err] = geo_strf_dyn_height_trapz(sa, ct, p, p_ref)
% GEO_STRF_DYN_HEIGHT_TRAPZ Geostrophic streamfunction of one profile.
%   [dyn_height] = ricemath.teos10.geo_strf_dyn_height_trapz(sa, ct, p, p_ref)
% Inputs: real sa (g/kg), ct (degrees C), p (dbar) vectors of equal length >= 2.
% p_ref: real scalar reference sea pressure (dbar).
% Outputs: n element columns; single input selects single precision.
% dyn_height: m^2/s^2.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dyn_height, err] = ricemath_teos10_call('geo_strf_dyn_height_trapz', nargout, sa, ct, p, p_ref);
end
