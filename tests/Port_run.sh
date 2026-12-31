#!/bin/sh
# Stands for ./openmx in the runs of tools/file_cases.py, also for the processes that OpenMX starts itself. It notes the
# exit status and the arguments of every process, which system() leaves without a trace. Each of several ranks gets
# streams of its own, because a launcher may mix them.
rank=
if test -n "$PORT_RANKS"; then
  rank=.${OMPI_COMM_WORLD_RANK-${PMIX_RANK-${PMI_RANK-${SLURM_PROCID?The launcher names no rank}}}}
  exec >>"../stdout$rank.txt" 2>>"../stderr$rank.txt"
fi
../program "$@"
status=$?
echo "$status $*" >>"../ends$rank.txt"
exit "$status"
