Continue the retained Java jar and Maven workflow implementation under packet revision 3.
Read repository rules and inspect the out-of-scope .gitignore finding before choosing a fix.
Preserve needed work and existing acceptance criteria; run focused checks and the offline project gate.
The .gitignore additions are unnecessary when staging uses java/target; found LoaderTest assumes a library property absent in the workflow, so verify and fix that jar-only path too.
