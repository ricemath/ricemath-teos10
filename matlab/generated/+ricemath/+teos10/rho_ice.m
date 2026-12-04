function [out, err] = rho_ice(t, p)
% RHO_ICE TEOS-10 rho_ice.
%   out = ricemath.teos10.rho_ice(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('rho_ice', nargout, t, p);
end
