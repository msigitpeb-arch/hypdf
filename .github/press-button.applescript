-- Presses the button of Hyper PDF whose label contains the given text.
on run {wanted}
  tell application "System Events" to tell process "Hyper PDF"
    set found to {}
    -- Kept in a variable: a repeat over the property itself reads no elements.
    set elements to entire contents of window 1
    repeat with element in elements
      try
        if role of element is "AXButton" then
          set label to (name of element as text) & "/" & (description of element as text)
          set end of found to label
          if label contains wanted then
            click element
            return "Clicked " & label
          end if
        end if
      end try
    end repeat
    error "No button " & wanted & " among " & (count of elements) & " elements: " & (found as text)
  end tell
end run
