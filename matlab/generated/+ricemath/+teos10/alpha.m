function [out, err] = alpha(sa, ct, p)
% ALPHA TEOS-10 alpha.
%   out = ricemath.teos10.alpha(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('alpha', nargout, sa, ct, p);
end
