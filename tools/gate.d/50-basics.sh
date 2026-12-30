step "Basics: the small rules of the repository"
python3 -I tools/parts.py --write
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
