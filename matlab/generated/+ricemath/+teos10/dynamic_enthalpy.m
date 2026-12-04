function out = dynamic_enthalpy(sa, ct, p)
%DYNAMIC_ENTHALPY TEOS-10 function dynamic_enthalpy, through the C library.
%   out = ricemath.teos10.dynamic_enthalpy(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `dynamic_enthalpy`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('dynamic_enthalpy', sa, ct, p);
end
