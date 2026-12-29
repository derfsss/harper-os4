/* Send the commands of a file to the resident Harper's ARexx port and
   write each with its answer, as Harper BATCH=<file> prints them.

       Rx session.rexx <commands file> <output file> [<port>]
*/
PARSE ARG commands output port .
IF port = '' THEN port = 'HARPER'
OPTIONS RESULTS
IF ~OPEN('in', commands, 'R') THEN DO
    SAY 'cannot read' commands
    EXIT 20
END
IF ~OPEN('out', output, 'W') THEN DO
    SAY 'cannot write' output
    EXIT 20
END
ADDRESS VALUE port
sent = 0
DO WHILE ~EOF('in')
    line = READLN('in')
    IF line = '' | LEFT(line, 1) = ';' THEN ITERATE
    (line)
    code = rc
    /* Kept now: CALL sets RESULT too. */
    IF code = 0 THEN answer = result
    CALL WRITELN('out', '> ' || line)
    CALL WRITELN('out', 'rc' code)
    IF code = 0 THEN CALL WRITELN('out', '= ' || answer)
    sent = sent + 1
    IF UPPER(WORD(line, 1)) = 'QUIT' THEN LEAVE
END
CALL CLOSE('in')
CALL CLOSE('out')
SAY sent 'commands sent to' port
EXIT 0
