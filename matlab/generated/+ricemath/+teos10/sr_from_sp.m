function [out, err] = sr_from_sp(sp)
% SR_FROM_SP TEOS-10 sr_from_sp.
%   out = ricemath.teos10.sr_from_sp(sp)
% Inputs (real arrays):
%   sp: unitless
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sr_from_sp', nargout, sp);
end
