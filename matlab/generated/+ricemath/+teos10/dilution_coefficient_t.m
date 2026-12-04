function out = dilution_coefficient_t(sa, t, p)
%DILUTION_COEFFICIENT_T TEOS-10 function dilution_coefficient_t, through the C library.
%   out = ricemath.teos10.dilution_coefficient_t(sa, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `dilution_coefficient_t`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('dilution_coefficient_t', sa, t, p);
end
