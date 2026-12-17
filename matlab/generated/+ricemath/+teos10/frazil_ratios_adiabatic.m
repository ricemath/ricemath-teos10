function [dsa_dct, dsa_dp, dct_dp, err] = frazil_ratios_adiabatic(sa, p, w_ih)
% FRAZIL_RATIOS_ADIABATIC TEOS-10 frazil_ratios_adiabatic.
%   [dsa_dct, dsa_dp, dct_dp] = ricemath.teos10.frazil_ratios_adiabatic(sa, p, w_ih)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
%   w_ih: unitless
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dsa_dct, dsa_dp, dct_dp, err] = ricemath_teos10_call('frazil_ratios_adiabatic', nargout, sa, p, w_ih);
end
