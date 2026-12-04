function out = ct_from_enthalpy(sa, h, p)
%CT_FROM_ENTHALPY TEOS-10 function ct_from_enthalpy, through the C library.
%   out = ricemath.teos10.ct_from_enthalpy(sa, h, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       h  specific enthalpy, J/kg
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `ct_from_enthalpy`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('ct_from_enthalpy', sa, h, p);
end
