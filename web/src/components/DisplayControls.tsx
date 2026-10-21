import type { DisplayCase, WordListPosition } from "@/wordsearch/display";
import { Field, FieldLabel, FieldLegend, FieldSet } from "@/components//ui/field";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { Switch } from "@/components/ui/switch";
import { Label } from "@/components/ui/label";

export interface DisplayControlsProps {
  displayCase: DisplayCase;
  setDisplayCase: (displayCase: DisplayCase) => void;
  wordListPosition: WordListPosition;
  setWordListPosition: (position: WordListPosition) => void;
  showAnswers: boolean;
  setShowAnswers: (show: boolean) => void;
}

export function DisplayControls({
  displayCase,
  setDisplayCase,
  wordListPosition,
  setWordListPosition,
  showAnswers,
  setShowAnswers,
}: DisplayControlsProps) {
  function handleCaseChange(newValue: string[]) {
    if (newValue.length == 0) return;

    let newCase = newValue[0];
    switch (newCase) {
      case "upper":
      case "lower":
        return setDisplayCase(newCase);
      default: {
        throw new Error(`unexpected display case: ${newCase}`);
      }
    }
  }

  function handlePositionChange(newPosition: string[]) {
    if (newPosition.length == 0) return;

    let position = newPosition[0];
    switch (position) {
      case "above":
      case "below":
      case "left":
      case "right":
        return setWordListPosition(position);
      default:
        throw new Error(`unexpected word list position: ${position}`);
    }
  }

  return (
    <FieldSet className="mb-4">
      <FieldLegend>Display options</FieldLegend>
      <Field>
        <FieldLabel>Display case</FieldLabel>
        <ToggleGroup
          value={[displayCase]}
          onValueChange={(value) => handleCaseChange(value)}
          variant="outline"
        >
          <ToggleGroupItem value="lower" aria-label="Lowercase">
            abc
          </ToggleGroupItem>
          <ToggleGroupItem value="upper" aria-label="Uppercase">
            ABC
          </ToggleGroupItem>
        </ToggleGroup>
      </Field>
      <Field>
        <FieldLabel>Word list position</FieldLabel>
        <ToggleGroup
          value={[wordListPosition]}
          onValueChange={(position) => handlePositionChange(position)}
          variant="outline"
        >
          <ToggleGroupItem value="above" aria-label="Above grid">
            Above
          </ToggleGroupItem>
          <ToggleGroupItem value="below" aria-label="Below grid">
            Below
          </ToggleGroupItem>
          <ToggleGroupItem value="left" aria-label="Left of grid">
            Left
          </ToggleGroupItem>
          <ToggleGroupItem value="right" aria-label="Right of grid">
            Right
          </ToggleGroupItem>
        </ToggleGroup>
      </Field>
      <div className="flex items-center space-x-2">
        <Switch
          checked={showAnswers}
          onCheckedChange={(value) => setShowAnswers(value)}
          id="show-answers"
        />
        <Label htmlFor="show-answers">Show answers</Label>
      </div>
    </FieldSet>
  );
}
