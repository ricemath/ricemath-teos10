function out = ct_freezing(sa, p)
%CT_FREEZING TEOS-10 function ct_freezing, through the C library.
%   out = ricemath.teos10.ct_freezing(sa, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `ct_freezing`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('ct_freezing', sa, p);
end
