function [out, err] = kappa_ice(t, p)
% KAPPA_ICE TEOS-10 kappa_ice.
%   out = ricemath.teos10.kappa_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('kappa_ice', nargout, t, p);
end
