/* Feasibility test: the structure layouts feas/src/main.rs assumes, checked
   by the compiler against the SDK:
       ppc-amigaos-gcc -mcrt=clib4 -fsyntax-only layout.c */
#include <stddef.h>
#include <exec/types.h>
#include <exec/ports.h>
#include <rexx/storage.h>
#include <libraries/commodities.h>

_Static_assert(sizeof(struct RexxMsg) == 128, "RexxMsg size");
_Static_assert(offsetof(struct RexxMsg, rm_Action) == 28, "rm_Action");
_Static_assert(offsetof(struct RexxMsg, rm_Result1) == 32, "rm_Result1");
_Static_assert(offsetof(struct RexxMsg, rm_Result2) == 36, "rm_Result2");
_Static_assert(offsetof(struct RexxMsg, rm_Args) == 40, "rm_Args");
_Static_assert(RXFF_RESULT == (1 << 17), "RXFF_RESULT");

_Static_assert(sizeof(struct NewBroker) == 26, "NewBroker size");
_Static_assert(offsetof(struct NewBroker, nb_Name) == 2, "nb_Name");
_Static_assert(offsetof(struct NewBroker, nb_Unique) == 14, "nb_Unique");
_Static_assert(offsetof(struct NewBroker, nb_Pri) == 18, "nb_Pri");
_Static_assert(offsetof(struct NewBroker, nb_Port) == 20, "nb_Port");
_Static_assert(offsetof(struct NewBroker, nb_ReservedChannel) == 24, "nb_ReservedChannel");
_Static_assert(NB_VERSION == 5 && NBU_UNIQUE == 1 && CX_FILTER == 1 && CX_SEND == 3, "constants");
_Static_assert(CXM_IEVENT == (1 << 5) && CXM_COMMAND == (1 << 6) && CXCMD_KILL == 23, "message constants");
