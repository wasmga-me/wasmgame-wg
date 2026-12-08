function point3d(x, y, z)
{
   this.num = num;
   this.x = x;
   this.y = y;
   this.z = z;
   this.scale = 100;
   num++;
}
function line(from, to)
{
   this.num = num;
   this.from = from;
   this.to = to;
   num++;
}
num = 1;
perspective = 270;
XRotation = 0;
YRotation = 0;
ZRotation = 0;
point3d.prototype.draw = function()
{
   _root.space.attachMovie("point","point" + this.num,this.num);
   with(eval("_root.space.point" + this.num))
   {
      _x = this.x * (this.z / perspective + 1);
      _y = this.y * (this.z / perspective + 1);
      _xscale = this.scale;
      _yscale = this.scale;
   }
   eval("_root.space.point" + this.num).mynum = this.num;
};
point3d.prototype.rotate = function(rotX, rotY, rotZ)
{
   var y1 = this.y * Math.cos(rotX) + this.z * Math.sin(rotX);
   var z1 = this.y * (- Math.sin(rotX)) + this.z * Math.cos(rotX);
   var x1 = this.x * Math.cos(rotY) + z1 * (- Math.sin(rotY));
   var z2 = this.x * Math.sin(rotY) + z1 * Math.cos(rotY);
   var x2 = x1 * Math.cos(rotZ) + y1 * Math.sin(rotZ);
   var y2 = x1 * (- Math.sin(rotZ)) + y1 * Math.cos(rotZ);
   this.scale = this.z / 2 + 100 + (this.z / _root.perspective + 1);
   this.x = x2;
   this.y = y2;
   this.z = z2;
};
line.prototype.draw = function()
{
   fX = eval("_root.space.point" + this.from)._x;
   fY = eval("_root.space.point" + this.from)._y;
   tX = eval("_root.space.point" + this.to)._x;
   tY = eval("_root.space.point" + this.to)._y;
   _root.space.attachMovie("line","line" + this.num,this.num);
   with(eval("_root.space.line" + this.num))
   {
      _x = fX;
      _y = fY;
      _xscale = tX - fX;
      _yscale = tY - fY;
   }
};
points = new Array();
totalpoints = 8;
points[1] = new point3d(-50,-50,-50);
points[2] = new point3d(-50,50,-50);
points[3] = new point3d(50,50,-50);
points[4] = new point3d(50,-50,-50);
points[5] = new point3d(-50,-50,50);
points[6] = new point3d(-50,50,50);
points[7] = new point3d(50,50,50);
points[8] = new point3d(50,-50,50);
lines = new Array();
totallines = 12;
lines[1] = new Line("1","2");
lines[2] = new Line("6","5");
lines[3] = new Line("6","7");
lines[4] = new Line("3","2");
lines[5] = new Line("1","4");
lines[6] = new Line("6","2");
lines[7] = new Line("8","5");
lines[8] = new Line("8","7");
lines[9] = new Line("3","7");
lines[10] = new Line("8","4");
lines[11] = new Line("1","5");
lines[12] = new Line("3","4");
