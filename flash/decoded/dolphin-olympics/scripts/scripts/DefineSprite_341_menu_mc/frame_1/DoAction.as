my_txt.html = true;
var styles = new TextField.StyleSheet();
styles.onLoad = function(success)
{
   if(success)
   {
      my_txt.styleSheet = styles;
   }
   else
   {
      trace("Unable to load CSS file.");
   }
};
styles.load("helpFile_fla.css");
var lorem_lv = new LoadVars();
lorem_lv.onData = function(src)
{
   if(src != undefined)
   {
      my_txt.htmlText = src;
   }
   else
   {
      my_txt.htmlText = "<p>Unable to load external file.</p>";
   }
};
lorem_lv.load("helpFile.html");
