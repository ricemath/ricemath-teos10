function out = n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)
%N_SQUARED TEOS-10 function n_squared, through the C library.
%   out = ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa1  Absolute Salinity, g/kg
%       ct1  Conservative Temperature, degrees C
%       p1  sea pressure, dbar
%       sa2  Absolute Salinity, g/kg
%       ct2  Conservative Temperature, degrees C
%       p2  sea pressure, dbar
%       grav  gravity, m/s^2
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `n_squared`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('n_squared', sa1, ct1, p1, sa2, ct2, p2, grav);
end
