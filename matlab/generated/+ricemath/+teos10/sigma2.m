function out = sigma2(sa, ct)
% SIGMA2 TEOS-10 sigma2.
%   out = ricemath.teos10.sigma2(sa, ct)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sigma2', sa, ct);
end
