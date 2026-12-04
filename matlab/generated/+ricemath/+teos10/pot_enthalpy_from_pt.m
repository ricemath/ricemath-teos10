function out = pot_enthalpy_from_pt(sa, pt)
%POT_ENTHALPY_FROM_PT TEOS-10 function pot_enthalpy_from_pt, through the C library.
%   out = ricemath.teos10.pot_enthalpy_from_pt(sa, pt)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       pt  potential temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `pot_enthalpy_from_pt`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('pot_enthalpy_from_pt', sa, pt);
end
