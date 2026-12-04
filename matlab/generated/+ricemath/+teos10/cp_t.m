function out = cp_t(sa, t, p)
%CP_T TEOS-10 function cp_t, through the C library.
%   out = ricemath.teos10.cp_t(sa, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `cp_t`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('cp_t', sa, t, p);
end
