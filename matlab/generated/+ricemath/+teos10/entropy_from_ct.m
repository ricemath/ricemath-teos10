function [out, err] = entropy_from_ct(sa, ct)
% ENTROPY_FROM_CT TEOS-10 entropy_from_ct.
%   out = ricemath.teos10.entropy_from_ct(sa, ct)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('entropy_from_ct', nargout, sa, ct);
end
