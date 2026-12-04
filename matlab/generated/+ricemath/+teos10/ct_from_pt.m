function [out, err] = ct_from_pt(sa, pt)
% CT_FROM_PT TEOS-10 ct_from_pt.
%   out = ricemath.teos10.ct_from_pt(sa, pt)
% Inputs (real arrays):
%   sa: g/kg
%   pt: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('ct_from_pt', nargout, sa, pt);
end
