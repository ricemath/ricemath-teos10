function [out, err] = sa_freezing_from_ct(ct, p)
% SA_FREEZING_FROM_CT TEOS-10 sa_freezing_from_ct.
%   out = ricemath.teos10.sa_freezing_from_ct(ct, p)
% Inputs (real arrays):
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sa_freezing_from_ct', nargout, ct, p);
end
