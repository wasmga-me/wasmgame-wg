function explode()
{
   var c = 0;
   while(c < 35)
   {
      eval("pp" + c)._x *= 1.6;
      eval("pp" + c)._y *= 1.6;
      eval("pp" + c)._alpha -= 35;
      c++;
   }
   var d = c + 1;
   while(d < c + 200)
   {
      eval("pd" + d)._x *= 1.6;
      eval("pd" + d)._y *= 1.6;
      eval("pd" + d)._alpha -= 25;
      d++;
   }
}
var c = 0;
var d = 0;
explode();
