function varargout = ricemath_teos10_call(name, requested, varargin)
    % RICEMATH_TEOS10_CALL Return results and optional C error details.
    % Copyright (c) 2026 Kevin J. Rice
    outputs = 1;
    if strcmp(name, 'n_squared_profile')
        outputs = 2;
    elseif strcmp(name, 'turner_profile')
        outputs = 3;
    elseif any(strcmp(name, {'frazil_ratios_adiabatic', 'frazil_properties', ...
                             'frazil_properties_potential'}))
        outputs = 3;
    elseif any(strcmp(name, {'ct_first_derivatives', 'pt_first_derivatives', ...
                             'ct_freezing_first_derivatives', ...
                             'melting_ice_into_seawater'}))
        outputs = 2;
    elseif strcmp(name, 'ct_first_derivatives_wrt_t')
        outputs = 3;
    end
    is_single = any(cellfun(@(a) isa(a, 'single'), varargin));
    [varargout{1:outputs}, err] = ricemath_teos10_mex(name, is_single, varargin{:});
    if ~isempty(err)
        switch err.kind_name
            case 'invalid_input'
                err.message = sprintf('invalid input %s: %s', err.field, err.reason);
            otherwise
                err.message = sprintf('%s: %s', strrep(err.kind_name, '_', ' '), err.reason);
        end
        if requested <= outputs
            error(['ricemath:teos10:' err.kind_name], '%s', err.message);
        end
    end
    varargout{outputs + 1} = err;
end
