"""Check fresh single-rank steepest-descent updates alongside the SCF observations."""
from compare_scf import snapshot_files


def compare_md(reference, candidate, atol, rtol, *, steps, atoms):
    """Compare both MD_pac streams and require the step and atom counts observed by SCF."""
    with snapshot_files(reference, candidate, atol, rtol) as records:
        ranks, threads, mode, count, initial, limit, restart = records.header('OPT', 7)
        records.require((ranks, threads, mode, count, initial, restart) == (1, 1, 3, atoms, 0, 0)
                        and atoms > 0 and 0 < steps <= limit, 'unexpected optimization profile')
        criterion = records.pair('MD_Opt_criterion', 0)
        records.require(min(criterion) >= 0, 'negative force criterion')
        fixed = []
        for atom in range(1, atoms + 1):
            index, *mask = records.header('FIXED', 4)
            records.require(index == atom and max(mask) <= 1, 'invalid fixed axes')
            fixed.extend(mask)

        forces, scales = [], []
        moved_steps = 0
        for step in range(1, steps + 1):
            start = records.values
            records.require(records.header('BEFORE', 2) == (step, 0), 'unexpected entry into MD_pac')
            iteration, done = records.header('AFTER', 2)
            records.require(iteration == step and done in (0, 1), 'unexpected return from MD_pac')
            records.require(bool(done or step == limit) == (step == steps), 'inconsistent optimization stop')
            force = records.pair('Max_Force', 0)
            records.require(min(force) >= 0 and all((f < c) == bool(done) for f, c in zip(force, criterion)),
                            'maximum force and geometry convergence disagree')
            forces.append(force)
            scales.append(records.pair('SD_scaling', 0))
            records.require(min(scales[-1]) > 0, 'nonpositive step scale')
            records.value('SD_scaling_user', 0)
            for i in range(1, 6):
                records.value('Past_Utot', i)
            moved = [False, False]
            for axis, frozen in enumerate(fixed):
                delta = records.pair('displacement', axis)
                if frozen or step == steps:
                    records.require(not any(delta), 'coordinate moved on a fixed axis or at termination')
                for side in (0, 1):
                    moved[side] |= delta[side] != 0
                records.require(not any(records.pair('force_change', axis)), 'gradient changed in MD_pac')
            records.require(moved[0] == moved[1], 'different movement decisions')
            moved_steps += moved[0]
            records.require(records.header('END', 2) == (step, records.values - start), 'wrong MD counts')
        records.require(records.row(optional=True) is None, 'extra MD records')
        return dict(md_switch=mode, md_converged=bool(done), md_moved_steps=moved_steps,
                    md_fixed_axes=sum(fixed), md_max_iter=limit, md_values=records.values,
                    md_max_abs_error=records.max_error, md_max_force=forces, md_sd_scaling=scales)
