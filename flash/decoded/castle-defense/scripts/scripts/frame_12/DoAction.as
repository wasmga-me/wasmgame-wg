stop();
var gamemode = 0;
var i = 0;
while(i < 5)
{
   with(eval("stickT" + i))
   {
      _x = random(550);
      _y = (- i) * 2000;
   }
   i++;
}
