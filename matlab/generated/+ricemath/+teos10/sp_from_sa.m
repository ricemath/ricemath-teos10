function [out, err] = sp_from_sa(sa, delta_sa)
% SP_FROM_SA TEOS-10 sp_from_sa.
%   out = ricemath.teos10.sp_from_sa(sa, delta_sa)
% Inputs (real arrays):
%   sa: g/kg
%   delta_sa: g/kg
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sp_from_sa', nargout, sa, delta_sa);
end
