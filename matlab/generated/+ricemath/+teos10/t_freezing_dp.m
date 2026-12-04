function [out, err] = t_freezing_dp(sa, p)
% T_FREEZING_DP TEOS-10 t_freezing_dp.
%   out = ricemath.teos10.t_freezing_dp(sa, p)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('t_freezing_dp', nargout, sa, p);
end
