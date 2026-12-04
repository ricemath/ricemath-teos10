function [out1, out2, out3] = ct_first_derivatives_wrt_t(sa, t, p)
%CT_FIRST_DERIVATIVES_WRT_T TEOS-10 function ct_first_derivatives_wrt_t, through the C library.
%   [out1, out2, out3] = ricemath.teos10.ct_first_derivatives_wrt_t(sa, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 3 result array(s) with the input shape, in the units of the
%   Rust documentation of `ct_first_derivatives_wrt_t`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out1, out2, out3] = ricemath_teos10_call('ct_first_derivatives_wrt_t', sa, t, p);
end
