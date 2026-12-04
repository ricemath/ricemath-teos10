function [out, err] = sa_from_sp(sp, delta_sa)
% SA_FROM_SP TEOS-10 sa_from_sp.
%   out = ricemath.teos10.sa_from_sp(sp, delta_sa)
% Inputs (real arrays):
%   sp: unitless
%   delta_sa: g/kg
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sa_from_sp', nargout, sp, delta_sa);
end
