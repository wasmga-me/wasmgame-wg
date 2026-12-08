function toDegrees(angleInRadians)
{
   return angleInRadians / 3.141592653589793 * 180;
}
function toRadians(angleInDegrees)
{
   return angleInDegrees / 180 * 3.141592653589793;
}
var sparks = new Array();
var sparkcount = 0;
var spread = 10 + Math.random() * 2;
var util = new Util();
var airFric = 0.5;
var baseV = 0;
this._alpha = 0;
var maxSparks = 50;
util = new Util();
var angleInc = 360 / maxSparks;
baseSpark_mc.cacheAsBitmap = true;
i = 0;
while(i < maxSparks)
{
   var newSpark = baseSpark_mc.duplicateMovieClip("spark_" + i,this.getNextHighestDepth());
   newSpark.angle = toRadians(i * angleInc);
   newSpark.vz = spread + Math.random() * 2;
   newSpark.vx = Math.cos(newSpark.angle) * newSpark.vz;
   newSpark.vy = Math.sin(newSpark.angle) * newSpark.vz;
   newSpark.filters = baseSpark_mc.filters;
   newSpark._alpha = 100;
   newSpark.cacheAsBitmap = true;
   sparks.push(newSpark);
   sparkcount++;
   i++;
}
baseSpark_mc.visible = false;
