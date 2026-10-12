import { useState } from "react";
import { Button } from "@/components/ui/button";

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
      <div>
        <input value={newWord} onChange={(event) => setNewWord(event.target.value)} />
        <Button onClick={submitWord}>Add word</Button>
      </div>
    </>
  );
}
