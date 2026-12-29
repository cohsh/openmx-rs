#ifndef PORT_LOCAL_ORBITALS_H
#define PORT_LOCAL_ORBITALS_H

/* A single loop keeps break and continue on the local atom. Check the index
 * before either lookup and visit the atom even when its orbital count is zero. */
#define PORT_FOR_LOCAL_ORBITALS(Port_m, Port_g, Port_n, Port_totals) \
  for (int Port_m = 1, Port_g, Port_n; \
       Port_m <= Matomnum && (Port_g = M2G[Port_m], Port_n = (Port_totals)[WhatSpecies[Port_g]], 1); \
       Port_m++)

#define PORT_FOR_LOCAL_COMPONENTS(Port_p, Port_components, Port_m, Port_g, Port_n, Port_totals) \
  for (int Port_p = 0; Port_p < (Port_components); Port_p++) \
    PORT_FOR_LOCAL_ORBITALS(Port_m, Port_g, Port_n, Port_totals)

#endif
