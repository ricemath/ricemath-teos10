function [out, err] = sound_speed(sa, ct, p)
% SOUND_SPEED TEOS-10 sound_speed.
%   out = ricemath.teos10.sound_speed(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sound_speed', nargout, sa, ct, p);
end
