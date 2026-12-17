#!/usr/bin/env bash
# ask.sh FORM NUMBER   one question to the local model. Prints: form, number, answer, right answer, tokens written
cd "$(dirname "$0")"; IFS='|' read -r d k c a p m < <(sed -n "$2p" cases.txt); want=$(sed -n "$2p" answers.txt); f="$1"
pay=$(tr ',' '\n' <<< "$p" | sed '/^$/d; s/\(.*\)=\(.*\)/\1,INV-7,\2/'); facts="Month end: 30 April 2026

invoices.csv
invoice,customer,date,kind,currency,amount
INV-7,Ash & Co,$d,$k,$c,$a

bank.csv
date,invoice,amount
$pay

rates.csv
$(cat rates.csv)

Invoices whose goods the customer says never arrived: $([ "$m" = yes ] && echo INV-7 || echo none)"
q="This is how a company works out what each customer owes at the month end.

$(cat "$f.txt")

THE BOOKS
$facts

What does Ash & Co owe at the month end? Follow the rules above exactly. Work it out in a few short lines, then end with one line: OWES 0.00"
r=$(jq -n --arg q "$q" '{model:"m",temperature:0,max_tokens:1500,chat_template_kwargs:{enable_thinking:false},messages:[{role:"user",content:$q}]}' | curl -s -m 300 http://127.0.0.1:8124/v1/chat/completions -H 'Content-Type: application/json' -d @-)
t=$(jq -r '.choices[0].message.content' <<< "$r"); mkdir -p said; printf '%s\n' "$t" > "said/$f-$2.txt"
got=$(grep -oE 'OWES[^0-9-]*-?[0-9,]+(\.[0-9]+)?' <<< "$t" | tail -1 | grep -oE '[0-9,]+(\.[0-9]+)?$' | tr -d ,); got=$(printf '%.2f' "${got:-99999}")
echo "$f $2 $got $want $(jq -r '.usage.completion_tokens' <<< "$r") $(jq -r '.usage.prompt_tokens' <<< "$r") $([ "$got" = "$want" ] && echo right || echo WRONG)"
