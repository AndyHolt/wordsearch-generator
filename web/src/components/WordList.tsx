import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, FieldError, FieldLegend, FieldSet } from "@/components/ui/field";

export interface WordListProps {
  words: string[];
  addWord: (word: string) => void;
}

export function WordList({ words, addWord }: WordListProps) {
  const [newWord, setNewWord] = useState("");

  const isEmpty = newWord.trim().length == 0;
  const isDuplicate = words
    .map((w) => w.trim().toLocaleLowerCase())
    .includes(newWord.trim().toLocaleLowerCase());

  function submitWord() {
    if (isEmpty || isDuplicate) return;

    addWord(newWord.trim());
    setNewWord("");
  }

  return (
    <form action={submitWord} className="mb-4">
      <FieldSet className="gap-y-2">
        <FieldLegend>Words</FieldLegend>
        <div>
          <ol>
            {words.map((word, idx) => (
              <li key={idx}>{word}</li>
            ))}
            {words.length == 0 && <li className="italic text-gray-500">No words yet</li>}
          </ol>
        </div>
        <Field data-invalid={isDuplicate} className="gap-y-1">
          <div className="flex gap-x-2">
            <Input
              value={newWord}
              onChange={(event) => setNewWord(event.target.value)}
              placeholder="Add word..."
              aria-invalid={isDuplicate}
            />
            <Button type="submit" disabled={isEmpty || isDuplicate}>
              Add word
            </Button>
          </div>
          {isDuplicate && <FieldError>Duplicate words are not allowed</FieldError>}
        </Field>
      </FieldSet>
    </form>
  );
}
