function out = sr_from_sp(sp)
%SR_FROM_SP TEOS-10 function sr_from_sp, through the C library.
%   out = ricemath.teos10.sr_from_sp(sp)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sp  Practical Salinity, unitless
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sr_from_sp`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sr_from_sp', sp);
end
