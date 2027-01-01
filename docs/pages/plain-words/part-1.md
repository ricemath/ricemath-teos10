# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### status_code

**In plain words:** Gives a number that identifies why a calculation failed. Use it to mark failed rows in a table of water measurements.

### function_count

**In plain words:** Counts the calculations available for processing whole columns of data. Use it when building a menu of calculations for a spreadsheet.

### function_info

**In plain words:** Gives the name, required inputs and results of a calculation selected by its number. Use it to label the columns needed for a table of measurements.

### function_id

**In plain words:** Finds the number used to select a calculation from its name. Use it before applying that calculation to a column of measurements.

### call_batch

**In plain words:** Gives a result and a success or failure code for each row of a calculation, using higher precision numbers. Use it to process a table of water samples while keeping track of rows that fail.

### call_batch_f32

**In plain words:** Gives results and success or failure codes for a whole column, using lower precision numbers that take less space. Use it when your measurement table already stores numbers in this smaller form.

### call_batch_stats

**In plain words:** Gives summaries such as the average and largest result while calculating rows of data. Use it for a large measurement table when you want a summary without storing every result.

### enthalpy

**In plain words:** Gives the energy per amount of seawater, including the energy associated with pressure and the space the water takes up. Use it when tracking energy as water is heated or mixed.

### internal_energy

**In plain words:** Gives the energy per amount of seawater after removing the part associated with pressure and the space it takes up. Use it when an energy balance calls for the energy within the water.

### kappa

**In plain words:** Tells how much seawater shrinks as pressure rises without heat entering or leaving it. Use it when studying how water responds to being squeezed at depth.

### alpha_on_beta

**In plain words:** Compares the expansion caused by warming with the contraction caused by adding salt. Use it when comparing how temperature and salt affect the space a water sample takes up.

### specvol_anom_standard

**In plain words:** Gives the difference in space taken up by equal amounts of seawater and reference ocean water at the same pressure. Use it when comparing a water sample with the library's standard reference.

### dynamic_enthalpy

**In plain words:** Gives the energy per amount of seawater left after subtracting its heat content measured relative to surface pressure. Use it to separate this part from the total energy in a water sample.

### sa_from_rho

**In plain words:** Finds how much salt seawater contains from its mass per space, pressure and a temperature measure based on heat content. Use it when a water sample's density is known and its salt content is needed.

### ct_maxdensity

**In plain words:** Finds the temperature measure based on heat content at which water is most dense within the search range. Use it to locate the point where warming changes from making a sample denser to making it less dense.

### t_freezing_dsa

**In plain words:** Tells how the freezing temperature changes when the salt content changes at fixed pressure. Use it to assess how a change in salt affects when a water sample starts to freeze.

### t_freezing_dp

**In plain words:** Tells how the freezing temperature changes when pressure changes at fixed salt content. Use it to assess how freezing conditions differ as a water sample moves deeper.

### latentheat_melting

**In plain words:** Gives the heat needed per amount of ice melted into seawater at its freezing point. Use it in a heat budget for ice and seawater.

### sa_freezing_from_t

**In plain words:** Finds the salt content that makes seawater freeze at a given local temperature and pressure. Use it when a sample's freezing temperature is known from a thermometer.

### melting_ice_sa_ct_ratio

**In plain words:** Compares the change in salt content with the change in a temperature measure based on heat content as ice melts into seawater. Use it when the ice temperature and the surrounding water conditions are known.

### melting_ice_equilibrium_sa_ct_ratio

**In plain words:** Gives the relation between changes in salt content and a temperature measure based on heat content when melting ice and seawater share the freezing temperature. Use it for ice already in balance with the surrounding water.

### melting_ice_into_seawater

**In plain words:** Gives the final salt content and temperature measure based on heat content after a given amount of ice melts into seawater. Use it to work out the resulting water mixture.

### ct_freezing_first_derivatives

**In plain words:** Gives how the freezing point changes with salt content and pressure, using a temperature measure based on heat content. Use it when a seawater heat budget needs both freezing sensitivities together.

### sa_freezing_from_ct

**In plain words:** Finds the salt content at freezing from pressure and a temperature measure based on heat content. Use it when freezing conditions are recorded in a seawater heat budget rather than as a local thermometer reading.

### pressure_freezing_ct

**In plain words:** Finds the pressure where seawater with a known salt content freezes, using a temperature measure based on heat content. Use it to find freezing conditions along a water column.

### pot_enthalpy_ice_freezing

**In plain words:** Gives the energy per amount of ice at seawater's freezing point after allowing for its move to surface pressure without heat exchange. Use it to compare ice from depth on a common pressure basis.

### turner_angle

**In plain words:** Gives an angle that compares how temperature and salt differences affect the layering between two water samples. Use it to study how heat and salt together shape mixing between neighbouring depths.

### stability_ratio

**In plain words:** Gives a ratio comparing the effects of temperature and salt differences on density between two water samples. Use it to judge their relative roles in mixing between neighbouring depths.

### turner_profile

**In plain words:** Gives both an angle and a ratio comparing temperature and salt effects between each neighbouring pair of samples. Use it to examine changing water layers through a full set of measurements from a ship.

### grav

**In plain words:** Gives the strength of gravity from a place's distance north or south of the equator and its depth below the surface. Use it when calculating how strongly layers of seawater resist vertical movement.

### rm_teos10_bulk_summary_merge

**In plain words:** Combines two running summaries of calculated results into a single summary. Use it when separate chunks of a measurement table have been processed and their overall summary is needed.

### rm_teos10_bulk_call_stats

**In plain words:** Gives summaries while processing a column through the library's interface for programs written in C. Use it when that program needs averages or extremes and may not need to keep every result.

### rm_teos10_bulk_stats_merge

**In plain words:** Joins the statistics collected by separate column calculations through the library's interface for programs written in C. Use it to combine results from chunks of a large measurement table.
