function [dct_dsa, dct_dt, dct_dp, err] = ct_first_derivatives_wrt_t(sa, t, p)
% CT_FIRST_DERIVATIVES_WRT_T TEOS-10 ct_first_derivatives_wrt_t.
%   [dct_dsa, dct_dt, dct_dp] = ricemath.teos10.ct_first_derivatives_wrt_t(sa, t, p)
% Inputs (real arrays):
%   sa: g/kg
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dct_dsa, dct_dt, dct_dp, err] = ricemath_teos10_call('ct_first_derivatives_wrt_t', nargout, sa, t, p);
end
