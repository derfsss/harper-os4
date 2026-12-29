/* Feasibility test: drive the HARPER-FEAS port */
OPTIONS RESULTS
IF ~SHOW('P', 'HARPER-FEAS') THEN DO
  SAY 'no port'
  EXIT 20
END
ADDRESS 'HARPER-FEAS'
'CHECK This is an test'
SAY 'CHECK: rc' RC 'result' RESULT
'BOGUS command'
SAY 'BOGUS: rc' RC
'QUIT'
SAY 'QUIT: rc' RC
