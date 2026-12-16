function [out, err] = coriolis(lat)
% CORIOLIS TEOS-10 coriolis.
%   out = ricemath.teos10.coriolis(lat)
% Inputs (real arrays):
%   lat: degrees
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('coriolis', nargout, lat);
end
