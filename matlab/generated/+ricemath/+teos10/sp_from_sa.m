function out = sp_from_sa(sa, delta_sa)
%SP_FROM_SA TEOS-10 function sp_from_sa, through the C library.
%   out = ricemath.teos10.sp_from_sa(sa, delta_sa)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       delta_sa  Absolute Salinity anomaly, g/kg
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sp_from_sa`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sp_from_sa', sa, delta_sa);
end
