function out = internal_energy(sa, ct, p)
%INTERNAL_ENERGY TEOS-10 function internal_energy, through the C library.
%   out = ricemath.teos10.internal_energy(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `internal_energy`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('internal_energy', sa, ct, p);
end
