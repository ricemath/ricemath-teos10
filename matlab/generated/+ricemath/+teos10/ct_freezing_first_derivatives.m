function [dct_dsa, dct_dp, err] = ct_freezing_first_derivatives(sa, p)
% CT_FREEZING_FIRST_DERIVATIVES TEOS-10 ct_freezing_first_derivatives.
%   [dct_dsa, dct_dp] = ricemath.teos10.ct_freezing_first_derivatives(sa, p)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dct_dsa, dct_dp, err] = ricemath_teos10_call('ct_freezing_first_derivatives', nargout, sa, p);
end
