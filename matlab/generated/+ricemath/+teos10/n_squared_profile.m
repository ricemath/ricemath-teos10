function [n2, p_mid, err] = n_squared_profile(sa, ct, p, grav)
% N_SQUARED_PROFILE Adjacent-bottle profile.
%   [n2, p_mid] = ricemath.teos10.n_squared_profile(sa, ct, p, grav)
% Inputs: real sa (g/kg), ct (degrees C), p (dbar) vectors of equal length >= 2.
% grav: real scalar gravity (m/s^2).
% Outputs: n-1 element columns; single input selects single precision.
% n2: 1/s^2; p_mid: dbar.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [n2, p_mid, err] = ricemath_teos10_call('n_squared_profile', nargout, sa, ct, p, grav);
end
