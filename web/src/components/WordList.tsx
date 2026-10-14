import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, FieldError, FieldLegend, FieldSet } from "@/components/ui/field";
import { Sortable, SortableContent, SortableItem } from "@/components/ui/sortable";
import { GripVertical } from "lucide-react";

export interface WordListProps {
  words: string[];
  setWords: (newWords: string[]) => void;
}

export function WordList({ words, setWords }: WordListProps) {
  const [newWord, setNewWord] = useState("");

  const isEmpty = newWord.trim().length == 0;
  const isDuplicate = words
    .map((w) => w.trim().toLocaleLowerCase())
    .includes(newWord.trim().toLocaleLowerCase());

  function submitWord() {
    if (isEmpty || isDuplicate) return;

    setWords([...words, newWord.trim()]);
    setNewWord("");
  }

  return (
    <form action={submitWord} className="mb-4">
      <FieldSet className="gap-y-2">
        <FieldLegend>Words</FieldLegend>
        <div>
          <Sortable value={words} onValueChange={setWords}>
            <SortableContent className="flex flex-col gap-y-2">
              {words.map((word) => (
                <SortableItem
                  key={word}
                  value={word}
                  asHandle
                  render={
                    <div className="flex gap-2 items-center rounded-md border shadow-sm p-2" />
                  }
                >
                  <GripVertical className="size-4" />
                  <span className="flex-1">{word}</span>
                </SortableItem>
              ))}
            </SortableContent>
          </Sortable>
          {words.length == 0 && <div className="italic text-gray-500 mb-2">No words yet</div>}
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
