function [montgomery, err] = geo_strf_montgomery_trapz(sa, ct, p, p_ref)
% GEO_STRF_MONTGOMERY_TRAPZ Geostrophic streamfunction of one profile.
%   [montgomery] = ricemath.teos10.geo_strf_montgomery_trapz(sa, ct, p, p_ref)
% Inputs: real sa (g/kg), ct (degrees C), p (dbar) vectors of equal length >= 2.
% p_ref: real scalar reference sea pressure (dbar).
% Outputs: n element columns; single input selects single precision.
% montgomery: m^2/s^2.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [montgomery, err] = ricemath_teos10_call('geo_strf_montgomery_trapz', nargout, sa, ct, p, p_ref);
end
