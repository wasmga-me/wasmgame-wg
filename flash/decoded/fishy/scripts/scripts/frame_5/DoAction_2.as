i = 1;
while(i <= 8)
{
   points[i].rotate(XRotation,YRotation,ZRotation);
   points[i].draw();
   i++;
}
ii = int(12 / _totalframes * _framesloaded);
i = 0;
while(i <= ii)
{
   lines[i].draw();
   i++;
}
