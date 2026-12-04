function out = sound_speed(sa, ct, p)
%SOUND_SPEED TEOS-10 function sound_speed, through the C library.
%   out = ricemath.teos10.sound_speed(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sound_speed`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sound_speed', sa, ct, p);
end
