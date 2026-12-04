function [out, err] = n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)
% N_SQUARED TEOS-10 n_squared.
%   out = ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)
% Inputs (real arrays):
%   sa1: g/kg
%   ct1: degrees C
%   p1: dbar
%   sa2: g/kg
%   ct2: degrees C
%   p2: dbar
%   grav: m/s^2
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('n_squared', nargout, sa1, ct1, p1, sa2, ct2, p2, grav);
end
