function explode()
{
   var c = 0;
   while(c < 35)
   {
      eval("pp" + c)._x *= 0.3125;
      eval("pp" + c)._y *= 0.3125;
      eval("pp" + c)._alpha = 0;
      c++;
   }
   var d = c + 1;
   while(d < c + 200)
   {
      eval("pd" + d)._x *= 0.3125;
      eval("pd" + d)._y *= 0.3125;
      eval("pd" + d)._alpha = 0;
      d++;
   }
}
var c = 0;
var d = 0;
explode();
