function [dct_dsa, dct_dpt, err] = ct_first_derivatives(sa, pt)
% CT_FIRST_DERIVATIVES TEOS-10 ct_first_derivatives.
%   [dct_dsa, dct_dpt] = ricemath.teos10.ct_first_derivatives(sa, pt)
% Inputs (real arrays):
%   sa: g/kg
%   pt: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dct_dsa, dct_dpt, err] = ricemath_teos10_call('ct_first_derivatives', nargout, sa, pt);
end
