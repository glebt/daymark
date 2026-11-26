package main

import (
	"encoding/json"
	"os"
	"time"
)

// Event represents a calendar event with a title and date range
type Event struct {
	Title string `json:"title"`
	Start string `json:"start"`
	End   string `json:"end"`
}

// FindEvents finds all events that occur on the given date
func FindEvents(fileName, queryDate string) ([]Event, error) {
	// Parse target date
	target, err := time.Parse("2006-01-02", queryDate)
	if err != nil {
		return nil, err
	}

	// Read and parse JSON file
	data, err := os.ReadFile(fileName)
	if err != nil {
		return nil, err
	}

	var events []Event
	if err := json.Unmarshal(data, &events); err != nil {
		return nil, err
	}

	// Filter events that occur on the target date
	var matchingEvents []Event
	for _, event := range events {
		startDate, err := time.Parse("2006-01-02", event.Start)
		if err != nil {
			continue
		}
		endDate, err := time.Parse("2006-01-02", event.End)
		if err != nil {
			continue
		}

		// Check if target date is within the event's date range
		if (startDate.Before(target) || startDate.Equal(target)) &&
			(endDate.After(target) || endDate.Equal(target)) {
			matchingEvents = append(matchingEvents, event)
		}
	}

	return matchingEvents, nil
}
