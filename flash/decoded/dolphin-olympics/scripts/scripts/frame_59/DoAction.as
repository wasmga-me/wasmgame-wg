function main()
{
   thisGame.gameLoop();
}
var thisGame_mc = _root.attachMovie("game_mc","game_mc",1234);
thisGame = new Freestyle(thisGame_mc);
var gameID = setInterval(main,thisGame.get_frameRate());
