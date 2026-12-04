function out = grav(lat, z)
% GRAV TEOS-10 grav.
%   out = ricemath.teos10.grav(lat, z)
% Inputs (real arrays):
%   lat: degrees
%   z: m
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('grav', lat, z);
end
