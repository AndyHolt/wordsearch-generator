import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field } from "@/components/ui/field";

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

  return (
    <>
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
        <Button onClick={submitWord}>Add word</Button>
      </Field>
    </>
  );
}
