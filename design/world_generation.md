# World Generation

World generation should generate different biomes in a "realistic" manner, meaning that a desert should not generate in cold temperature.

## Prerequisites

* The equator runs along y = 0.
* Since the size of the world can be changed, the poles are at max y and min y.

## Considered real world phenomenon

* Temperature. Temperature should be hottest at the equator and coldest at the poles. Temperature on earth reaches from −89.2 °C to 56.7 °C
If we were to use a noise map, the temperature noise map would have a scale of 72.95 °C and a bias of -16.25 °C.
The noise map reaches from -1 to 1. multiplied by 72.95 °C it reaches from -72.95 °C to 72.95 °C. With a bias of -16.25 °C applied we get to the human temperature scale.
* Height map / Elevation. Earths highest point is Mount Everest with 8848.86 m. Earths lowest point is 10935 m (Mariana Trench). 70% of Earth are covered in water.
* Precipitation. Precipitation is loosely connected to temperature, but also to other factors such as elevation and winds.
* Humidity. Humidity is loosely connected to temperature, but also to other factors such as elevation, winds and precipitation. Humidity is measured in %relativeH and goes from 0 %relativeH to 100 %relativeH.
* Winds are Vectors with x/y speeds measured in km/h. They go from high pressure zones to low pressure zones. They are counter-clockwise for positive y and clockwise for negative y


## Generation
* Generate a elevation map. -1 means deepest ocean, +1 means highest mountains.
* Temperature goes from max (very cold) to 0 (very warm) to min y (very cold).