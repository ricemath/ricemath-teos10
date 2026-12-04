function [out, err] = sigma0(sa, ct)
% SIGMA0 TEOS-10 sigma0.
%   out = ricemath.teos10.sigma0(sa, ct)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sigma0', nargout, sa, ct);
end
