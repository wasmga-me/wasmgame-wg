stop();
readit = _parent._parent.timer;
digit1var = Math.floor(readit / 1080000);
digit2var = Math.floor(readit / 108000 - digit1var * 10);
digit3var = Math.floor(readit / 18000 - digit2var * 6 - digit1var * 6 * 10);
digit4var = Math.floor(readit / 1800 - digit3var * 10 - digit2var * 10 * 6 - digit1var * 10 * 6 * 10);
digit5var = Math.floor(readit / 300 - digit4var * 6 - digit3var * 6 * 10 - digit2var * 6 * 10 * 6 - digit1var * 6 * 10 * 6 * 10);
digit6var = Math.floor(readit / 30 - digit5var * 10 - digit4var * 10 * 6 - digit3var * 10 * 6 * 10 - digit2var * 10 * 6 * 10 * 6 - digit1var * 10 * 6 * 10 * 6 * 10);
digit1.gotoAndStop(digit1var + 1);
if(digit1var == 0)
{
   digit1.gotoAndStop(12);
}
digit2.gotoAndStop(digit2var + 1);
digit3.gotoAndStop(digit3var + 1);
digit4.gotoAndStop(digit4var + 1);
digit5.gotoAndStop(digit5var + 1);
digit6.gotoAndStop(digit6var + 1);
readit = _parent._parent.falls;
digitwvar = Math.floor(readit * 0.001);
digitxvar = Math.floor(readit * 0.01 - digitwvar * 10);
digityvar = Math.floor(readit * 0.1 - digitxvar * 10 - digitwvar * 100);
digitzvar = Math.floor(readit - digityvar * 10 - digitxvar * 100 - digitwvar * 1000);
digitw.gotoAndStop(digitwvar + 1);
if(digitwvar == 0)
{
   digitw.gotoAndStop(12);
}
digitx.gotoAndStop(digitxvar + 1);
if(digitwvar == 0 && digitxvar == 0)
{
   digitx.gotoAndStop(12);
}
digity.gotoAndStop(digityvar + 1);
if(digitwvar == 0 && digitxvar == 0 && digityvar == 0)
{
   digity.gotoAndStop(12);
}
digitz.gotoAndStop(digitzvar + 1);
readit = _parent._parent.moves;
digit1vara = Math.floor(readit * 0.00001);
digit2vara = Math.floor(readit * 0.0001 - digit1vara * 10);
digit3vara = Math.floor(readit * 0.001 - digit2vara * 10 - digit1vara * 100);
digit4vara = Math.floor(readit * 0.01 - digit3vara * 10 - digit2vara * 100 - digit1vara * 1000);
digit5vara = Math.floor(readit * 0.1 - digit4vara * 10 - digit3vara * 100 - digit2vara * 1000 - digit1vara * 10000);
digit6vara = Math.floor(readit - digit5vara * 10 - digit4vara * 100 - digit3vara * 1000 - digit2vara * 10000 - digit1vara * 100000);
digita.gotoAndStop(digit1vara + 1);
if(digit1vara == 0)
{
   digita.gotoAndStop(12);
}
digitb.gotoAndStop(digit2vara + 1);
if(digit1vara == 0 && digit2vara == 0)
{
   digitb.gotoAndStop(12);
}
digitc.gotoAndStop(digit3vara + 1);
if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0)
{
   digitc.gotoAndStop(12);
}
digitd.gotoAndStop(digit4vara + 1);
if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0 && digit4vara == 0)
{
   digitd.gotoAndStop(12);
}
digite.gotoAndStop(digit5vara + 1);
if(digit1vara == 0 && digit2vara == 0 && digit3vara == 0 && digit4vara == 0 && digit5vara == 0)
{
   digite.gotoAndStop(12);
}
digitf.gotoAndStop(digit6vara + 1);
