function out = enthalpy_t(sa, t, p)
%ENTHALPY_T TEOS-10 function enthalpy_t, through the C library.
%   out = ricemath.teos10.enthalpy_t(sa, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `enthalpy_t`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('enthalpy_t', sa, t, p);
end
