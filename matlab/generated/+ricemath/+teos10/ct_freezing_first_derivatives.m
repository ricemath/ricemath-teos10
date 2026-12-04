function [out1, out2] = ct_freezing_first_derivatives(sa, p)
%CT_FREEZING_FIRST_DERIVATIVES TEOS-10 function ct_freezing_first_derivatives, through the C library.
%   [out1, out2] = ricemath.teos10.ct_freezing_first_derivatives(sa, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       p  sea pressure, dbar
%
%   Outputs: 2 result array(s) with the input shape, in the units of the
%   Rust documentation of `ct_freezing_first_derivatives`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    [out1, out2] = ricemath_teos10_call('ct_freezing_first_derivatives', sa, p);
end
