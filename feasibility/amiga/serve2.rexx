/* Feasibility test: each text checked twice through the resident engine */
OPTIONS RESULTS
IF ~SHOW('P', 'HARPER-FEAS') THEN EXIT 20
ADDRESS 'HARPER-FEAS'
files = 'errors.md demo.md typography.md accents.md drawer/one.md lsdict.words errors.md demo.md typography.md accents.md drawer/one.md lsdict.words'
DO i = 1 TO WORDS(files)
  CALL TIME('R')
  'CHECK SYS:Test/harper/docs/'WORD(files, i)
  SAY LEFT(WORD(files, i), 15) RESULT '(rc' RC', round trip' TIME('E') 's)'
END
'QUIT'
