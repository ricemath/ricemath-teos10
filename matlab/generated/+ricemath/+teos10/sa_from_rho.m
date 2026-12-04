function [out, err] = sa_from_rho(rho, ct, p)
% SA_FROM_RHO TEOS-10 sa_from_rho.
%   out = ricemath.teos10.sa_from_rho(rho, ct, p)
% Inputs (real arrays):
%   rho: kg/m^3
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sa_from_rho', nargout, rho, ct, p);
end
