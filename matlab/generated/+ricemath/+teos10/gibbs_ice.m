function [out, err] = gibbs_ice(nt, np, t, p)
% GIBBS_ICE TEOS-10 gibbs_ice.
%   out = ricemath.teos10.gibbs_ice(nt, np, t, p)
% Inputs (real arrays):
%   nt: integer order
%   np: integer order
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('gibbs_ice', nargout, nt, np, t, p);
end
