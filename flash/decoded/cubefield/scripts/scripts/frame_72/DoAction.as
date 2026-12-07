stop();
hso = SharedObject.getLocal("cubefield");
if(hso.data.TopScore > 0)
{
   TopScore = hso.data.TopScore;
}
else
{
   TopScore = hso.data.TopScore = 0;
   hso.flush();
}
Score = 0;
var proj = new SimpleProjection(Stage.width,Stage.height,0.3,0.22,new Vector2(Stage.width / 2 - lowSurface._x,Stage.height / 2 - lowSurface._y));
var cubeSize = 70;
cubeField = new CubeField(proj,lowSurface,highSurface,cubeSize);
cubeField.GroundHeight = 150;
cubeField.FarPlane = 4000;
cubeField.NearPlane = -200;
