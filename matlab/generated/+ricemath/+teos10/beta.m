function [out, err] = beta(sa, ct, p)
% BETA TEOS-10 beta.
%   out = ricemath.teos10.beta(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('beta', nargout, sa, ct, p);
end
