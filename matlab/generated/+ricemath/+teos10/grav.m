function out = grav(lat, z)
%GRAV TEOS-10 function grav, through the C library.
%   out = ricemath.teos10.grav(lat, z)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       lat  latitude, degrees
%       z  height, m
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `grav`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('grav', lat, z);
end
