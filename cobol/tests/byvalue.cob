      *> Calls scalar functions with BY VALUE double and float arguments.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BYVALUE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A COMP-2 VALUE 1.0.
       01 E COMP-2 VALUE 0.1.
       01 M1 COMP-2 VALUE 0.001.
       01 M2 COMP-2 VALUE 1.0.
       01 OUT COMP-2 VALUE 0.
       01 F1 COMP-1 VALUE 1.0.
       01 F2 COMP-1 VALUE 0.1.
       01 F3 COMP-1 VALUE 0.001.
       01 F4 COMP-1 VALUE 1.0.
       01 FOUT COMP-1 VALUE 0.
       01 ST BINARY-LONG.
       01 DET PIC X(208).
       PROCEDURE DIVISION.
           CALL STATIC "rm_nbody_hill_radius" USING BY VALUE A E M1 M2
                BY REFERENCE OUT DET RETURNING ST
           DISPLAY ST " " OUT
           CALL STATIC "rm_nbody_hill_radius_f32" USING BY VALUE F1 F2
                F3 F4 BY REFERENCE FOUT DET RETURNING ST
           DISPLAY ST " " FOUT
           STOP RUN.
