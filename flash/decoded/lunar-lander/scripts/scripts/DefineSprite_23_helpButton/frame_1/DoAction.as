var buttonLabel1;
var buttonLabel2;
if(buttonLabel1 != undefined && buttonLabel1 != "" && buttonLabel1 != "keyNotFound")
{
   this.label_txt.text = buttonLabel1;
}
var mTextField = this.label_txt;
var mTextFormat = mTextField.getTextFormat();
var alignment = "center";
if(mTextField.textWidth + 2 >= mTextField._width)
{
   var ratio = 1.15 * mTextField.textWidth / mTextField._width;
   var initialHeight = mTextField._height;
   mTextFormat.size = Math.round(mTextFormat.size / ratio);
   mTextField.setTextFormat(mTextFormat);
   mTextField.autoSize = alignment;
   var finalHeight = mTextField._height;
   mTextField._y += (initialHeight - finalHeight) / 2;
}
stop();
