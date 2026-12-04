function [out, err] = gibbs(ns, nt, np, sa, t, p)
% GIBBS TEOS-10 gibbs.
%   out = ricemath.teos10.gibbs(ns, nt, np, sa, t, p)
% Inputs (real arrays):
%   ns: integer order
%   nt: integer order
%   np: integer order
%   sa: g/kg
%   t: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('gibbs', nargout, ns, nt, np, sa, t, p);
end
