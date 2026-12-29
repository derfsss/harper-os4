/* Feasibility test: checks through the resident engine's port */
OPTIONS RESULTS
IF ~SHOW('P', 'HARPER-FEAS') THEN DO
  SAY 'no port'
  EXIT 20
END
ADDRESS 'HARPER-FEAS'
DO round = 1 TO 3
  CALL TIME('R')
  'CHECK SYS:Test/harper/docs/errors.md'
  SAY 'errors.md:' RESULT '(rc' RC', round trip' TIME('E') 's)'
  CALL TIME('R')
  'CHECK SYS:Test/harper/docs/demo.md'
  SAY 'demo.md:  ' RESULT '(rc' RC', round trip' TIME('E') 's)'
END
'CHECK SYS:Test/harper/docs/nothing.md'
SAY 'missing file: rc' RC
'QUIT'
