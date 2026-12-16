function [out, err] = geostrophic_velocity(strf_a, strf_b, distance, lat)
% GEOSTROPHIC_VELOCITY TEOS-10 geostrophic_velocity.
%   out = ricemath.teos10.geostrophic_velocity(strf_a, strf_b, distance, lat)
% Inputs (real arrays):
%   strf_a: m^2/s^2
%   strf_b: m^2/s^2
%   distance: m
%   lat: degrees
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('geostrophic_velocity', nargout, strf_a, strf_b, distance, lat);
end
