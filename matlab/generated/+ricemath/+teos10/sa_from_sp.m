function out = sa_from_sp(sp, delta_sa)
%SA_FROM_SP TEOS-10 function sa_from_sp, through the C library.
%   out = ricemath.teos10.sa_from_sp(sp, delta_sa)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sp  Practical Salinity, unitless
%       delta_sa  Absolute Salinity anomaly, g/kg
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sa_from_sp`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sa_from_sp', sp, delta_sa);
end
