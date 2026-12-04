function out = t_freezing_dp(sa, p)
%T_FREEZING_DP TEOS-10 function t_freezing_dp, through the C library.
%   out = ricemath.teos10.t_freezing_dp(sa, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `t_freezing_dp`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('t_freezing_dp', sa, p);
end
