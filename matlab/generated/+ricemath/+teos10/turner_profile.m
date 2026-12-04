function [tu, rsubrho, p_mid, err] = turner_profile(sa, ct, p)
% TURNER_PROFILE Adjacent-bottle profile.
%   [tu, rsubrho, p_mid] = ricemath.teos10.turner_profile(sa, ct, p)
% Inputs: real sa (g/kg), ct (degrees C), p (dbar) vectors of equal length >= 2.
% Outputs: n-1 element columns; single input selects single precision.
% tu: degrees; rsubrho: dimensionless; p_mid: dbar.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [tu, rsubrho, p_mid, err] = ricemath_teos10_call('turner_profile', nargout, sa, ct, p);
end
