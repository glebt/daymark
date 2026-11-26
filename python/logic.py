import json
from datetime import datetime


def find_events(file_name, query_date):
    """Find events that occur on the given date."""
    target = datetime.fromisoformat(query_date).date()

    with open(file_name, 'r') as f:
        events = json.load(f)

    matching_events = []
    for event in events:
        start_date = datetime.fromisoformat(event['start']).date()
        end_date = datetime.fromisoformat(event['end']).date()

        if start_date <= target <= end_date:
            matching_events.append(event)

    return matching_events
