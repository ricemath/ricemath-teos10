function out = pt_from_t(sa, t, p, p_ref)
%PT_FROM_T TEOS-10 function pt_from_t, through the C library.
%   out = ricemath.teos10.pt_from_t(sa, t, p, p_ref)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%       p_ref  reference sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `pt_from_t`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('pt_from_t', sa, t, p, p_ref);
end
