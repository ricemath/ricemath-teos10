function test_replay()
    % TEST_REPLAY Compare every native R row through public wrappers, including NaN bits.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_TEOS10_RESULTS');
    assert(~isempty(path), 'RICEMATH_TEOS10_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    counts = [0 0];
    seen = cell(0, 1);
    rows = cell(0, 1);
    differences = cell(0, 1);
    ending = [];
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            assert(isempty(ending) && k == numel(lines), 'duplicate or misplaced END');
            ending = str2double(lines{k}(5:end));
            continue
        end
        f = strsplit(lines{k}, '\t');
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'invalid R row');
        precision = find(strcmp(f{2}, {'f64', 'f32'}));
        assert(numel(precision) == 1, 'invalid precision');
        counts(precision) = counts(precision) + 1;
        seen{end + 1, 1} = [f{2} ':' f{3}];
        rows{end + 1, 1} = [f{2} ':' f{4}];
        try
            compare_row(f);
        catch err
            differences{end + 1, 1} = sprintf('line %d %s %s: %s', k, f{3}, f{4}, err.message);
        end
    end
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(isempty(differences), 'native fixture differences');
    assert(sum(counts), ending, 'R count must equal END');
    assert(counts, [4134 4134]);
    assert(numel(unique(rows)), sum(counts), 'duplicate fixture rows');
    % The air functions have a separate independent reference format.
    test_freezing_air();
    for name = {'t_freezing_air', 'ct_freezing_air'}
        seen{end + 1, 1} = ['f64:' name{1}];
        seen{end + 1, 1} = ['f32:' name{1}];
    end
    check_coverage(seen);
end

function compare_row(f)
    % A dash denotes an absent result or detail, never a hexadecimal number.
    args = hex2num(char(strsplit(f{5}, ',')));
    if strcmp(f{2}, 'f32')
        args = single(args);
    end
    args = num2cell(args);
    [result, err] = ricemath.teos10.(f{3})(args{:});
    code = str2double(f{6});
    if code == 0
        assert(isempty(err));
        assert(~strcmp(f{7}, '-'), 'missing result bits');
        assert(lower(num2hex(double(result(:)))), char(strsplit(f{7}, ',')));
        assert(f{8}, '-');
    else
        assert(isempty(result));
        assert(err.status, code);
        assert(f{7}, '-');
        field = f{8};
        if strcmp(field, '-')
            field = '';
        end
        assert(err.field, field);
    end
end

function check_coverage(seen)
    % Pin the native producer gaps so added or removed coverage requires review.
    missing = {'n_squared_profile'; 'entropy_from_pt'; 'pt_from_entropy'; ...
               'entropy_from_ct'; 'ct_from_entropy'; 'ct_from_enthalpy'; 'sigma1'; ...
               'sigma2'; 'sigma3'; 'sigma4'; 'enthalpy'; 'internal_energy'; 'kappa'; ...
               'alpha_on_beta'; 'specvol_anom_standard'; 'dynamic_enthalpy'; 'sa_from_rho'; ...
               'ct_maxdensity'; 't_freezing_dsa'; 't_freezing_dp'; 'latentheat_melting'; ...
               'sa_freezing_from_t'; 'melting_ice_sa_ct_ratio'; ...
               'melting_ice_equilibrium_sa_ct_ratio'; 'sa_freezing_from_ct'; ...
               'pressure_freezing_ct'; 'pot_enthalpy_ice_freezing'; 'turner_angle'; ...
               'stability_ratio'; 'turner_profile'; 'grav'; 'entropy_ice'; 'enthalpy_ice'; ...
               'internal_energy_ice'; 'cp_ice'; 'specvol_ice'; 'alpha_wrt_t_ice'; ...
               'kappa_t_ice'; 'pt0_from_t_ice'; 'kappa_ice'; 'sound_speed_ice'; ...
               'adiabatic_lapse_rate_ice'; 'pressure_coefficient_ice'; ...
               'helmholtz_energy_ice'; 'chem_potential_water_ice'; ...
               'pt_from_t_ice'; 't_from_pt0_ice'; 'coriolis'; 'geostrophic_velocity'; ...
               'geo_strf_dyn_height_trapz'; 'geo_strf_montgomery_trapz'; ...
               'frazil_ratios_adiabatic'; 'frazil_properties'; 'frazil_properties_potential'};
    % These five have no native R rows; test_derivs_replay.m replays them from tests/data.
    replayed = {'ct_first_derivatives'; 'ct_first_derivatives_wrt_t'; 'pt_first_derivatives'; ...
                'melting_ice_into_seawater'; 'ct_freezing_first_derivatives'};
    names = ricemath.teos10.functions();
    for precision = {'f64', 'f32'}
        present = names(cellfun(@(n) any(strcmp(seen, [precision{1} ':' n])), names));
        present = [present(:); replayed(:)];
        assert(sort(setdiff(names, present)), sort(missing(:)), 'native producer coverage changed');
    end
end

%!test
%! % Given native results, when replayed, every R row matches and END agrees.
%! test_replay();

%!test
%! % Given no results variable, when replay starts, the failure names the variable.
%! saved = getenv('RICEMATH_TEOS10_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_TEOS10_RESULTS', saved));
%! setenv('RICEMATH_TEOS10_RESULTS', '');
%! caught = false;
%! try
%!   test_replay();
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'RICEMATH_TEOS10_RESULTS')));
%! end
%! assert(caught);
