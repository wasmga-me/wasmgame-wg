function explode()
{
   var c = 0;
   while(c < 35)
   {
      duplicateMovieClip(PuppyPiece,"pp" + c,16384 + c);
      rdm = random(10);
      temp = 10 * rdm + random(25) * random(8);
      setProperty("pp" + c, _X, -1 * temp);
      setProperty("pp" + c, _Y, 20 - random(4) * random(temp * 0.65));
      setProperty("pp" + c, _rotation, 36 * rdm);
      setProperty("pp" + c, _xscale, 10 + random(150));
      setProperty("pp" + c, _yscale, 10 + random(150));
      setProperty("pp" + c, _alpha, 0);
      current_color = new ColorTransform(0,1,1,1,0,0,255,0);
      current_transform = new Transform(eval("pp" + c));
      current_transform.colorTransform = current_color;
      c++;
   }
   var d = c + 1;
   while(d < c + 101)
   {
      var newPD = PuppyDirt.duplicateMovieClip("pd" + d,d);
      temp = random(50) + random(25) * random(10);
      newPD._x -= temp;
      newPD._y = 20 - random(4) * random(temp);
      newPD._rotation = random(360);
      newPD._xscale = 10 + random(140);
      newPD._yscale = 10 + random(140);
      newPD._alpha = 0;
      d++;
   }
   flip = 0;
   var d = c + 101;
   while(d < c + 200)
   {
      var newPD = PuppyDirt.duplicateMovieClip("pd" + d,d);
      tempx = random(12) + random(10) * random(5);
      tempy = random(25) + random(10) * random(5);
      if(flip == 0)
      {
         tempx *= -1;
         flip = 1;
      }
      else
      {
         flip = 0;
      }
      newPD._x = tempx;
      newPD._y = 20 - random(tempy);
      newPD._rotation = random(360);
      newPD._xscale = 60 + random(40);
      newPD._yscale = 60 + random(40);
      newPD._alpha = 0;
      d++;
   }
}
stop();
var c = 0;
var d = 0;
var current_color = new ColorTransform();
explode();
