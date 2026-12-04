function out = sa_from_rho(rho, ct, p)
%SA_FROM_RHO TEOS-10 function sa_from_rho, through the C library.
%   out = ricemath.teos10.sa_from_rho(rho, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       rho  density, kg/m^3
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sa_from_rho`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sa_from_rho', rho, ct, p);
end
