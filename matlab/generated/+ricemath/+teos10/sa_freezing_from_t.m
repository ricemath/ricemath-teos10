function [out, err] = sa_freezing_from_t(t, p)
% SA_FREEZING_FROM_T TEOS-10 sa_freezing_from_t.
%   out = ricemath.teos10.sa_freezing_from_t(t, p)
% Inputs (real arrays):
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sa_freezing_from_t', nargout, t, p);
end
