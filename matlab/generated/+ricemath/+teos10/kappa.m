function [out, err] = kappa(sa, ct, p)
% KAPPA TEOS-10 kappa.
%   out = ricemath.teos10.kappa(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('kappa', nargout, sa, ct, p);
end
