function out = rho(sa, ct, p)
%RHO TEOS-10 function rho, through the C library.
%   out = ricemath.teos10.rho(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `rho`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('rho', sa, ct, p);
end
