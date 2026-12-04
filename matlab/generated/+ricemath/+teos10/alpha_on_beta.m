function [out, err] = alpha_on_beta(sa, ct, p)
% ALPHA_ON_BETA TEOS-10 alpha_on_beta.
%   out = ricemath.teos10.alpha_on_beta(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('alpha_on_beta', nargout, sa, ct, p);
end
