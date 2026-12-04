function [out, err] = t_from_ct(sa, ct, p)
% T_FROM_CT TEOS-10 t_from_ct.
%   out = ricemath.teos10.t_from_ct(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('t_from_ct', nargout, sa, ct, p);
end
