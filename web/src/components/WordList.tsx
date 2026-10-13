import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, FieldLegend, FieldSet } from "@/components/ui/field";

export interface WordListProps {
  words: string[];
  addWord: (word: string) => void;
}

export function WordList({ words, addWord }: WordListProps) {
  const [newWord, setNewWord] = useState("");

  function submitWord() {
    let word = newWord.trim();
    if (!word) return;

    addWord(word);
    setNewWord("");
  }

  const isEmpty = newWord.trim().length == 0;

  return (
    <form action={submitWord}>
      <FieldSet>
        <FieldLegend>Words</FieldLegend>
        <div>
          <ol>
            {words.map((word, idx) => (
              <li key={idx}>{word}</li>
            ))}
          </ol>
        </div>
        <Field orientation="horizontal">
          <Input
            value={newWord}
            onChange={(event) => setNewWord(event.target.value)}
            placeholder="Add word..."
          />
          <Button type="submit" disabled={isEmpty}>
            Add word
          </Button>
        </Field>
      </FieldSet>
    </form>
  );
}
