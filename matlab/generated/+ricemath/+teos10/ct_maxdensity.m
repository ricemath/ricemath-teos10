function [out, err] = ct_maxdensity(sa, p)
% CT_MAXDENSITY TEOS-10 ct_maxdensity.
%   out = ricemath.teos10.ct_maxdensity(sa, p)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('ct_maxdensity', nargout, sa, p);
end
