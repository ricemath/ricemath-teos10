function out = sp_from_sr(sr)
%SP_FROM_SR TEOS-10 function sp_from_sr, through the C library.
%   out = ricemath.teos10.sp_from_sr(sr)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sr  Reference Salinity, g/kg
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sp_from_sr`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sp_from_sr', sr);
end
