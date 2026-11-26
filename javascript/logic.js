const fs = require('fs');

/**
 * Find events that occur on the given date.
 * @param {string} fileName - Path to the JSON file containing events
 * @param {string} queryDate - Date string in YYYY-MM-DD format
 * @returns {Array} Array of events that occur on the given date
 */
function findEvents(fileName, queryDate) {
  const target = new Date(queryDate);
  const data = fs.readFileSync(fileName, 'utf8');
  const events = JSON.parse(data);

  return events.filter(event => {
    const startDate = new Date(event.start);
    const endDate = new Date(event.end);

    return startDate <= target && target <= endDate;
  });
}

module.exports = { findEvents };
